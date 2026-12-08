// SPDX-License-Identifier: BUSL-1.1
// Copyright 2024-2025 Michael Pozhidaev <msp@luwrain.org>


#include"os.h"
#include"Funcs.h"

using namespace std;
using namespace GuideCraft;

//General

void Funcs::fTruncate(int fd, off_t size)
{
    if (ftruncate(fd, size) == -1)
      throw runtime_error(string("ftruncate(): ") + strerror(errno));
}

	void* Funcs::mMap(int fd, off_t size, int prot)
	{
	    void* const ptr = mmap(NULL, size, prot, MAP_SHARED, fd, 0);
	      if (ptr == MAP_FAILED)
		throw runtime_error(string("mmap(): ") + strerror(errno));
	}

//Shared memory

int Funcs::shmOpen(const string& name, int flags, mode_t mode)
{
  const int res = shm_open(name.c_str(), flags, mode);
  if (res == -1)
    throw runtime_error(string("shm_open(") + name + "): " + strerror(errno));
  return res;
}

void Funcs::pthreadCondAttrInit(pthread_condattr_t& attr)
{
  if (pthread_condattr_init(&attr) != 0)
    throw runtime_error("pthread_condattr_init() failed");
}

void Funcs::pthreadCondInit(pthread_cond_t& cond, pthread_condattr_t& attr)
{
  if (pthread_cond_init(&cond, &attr) != 0)
    throw runtime_error("pthread_cond_init()() failed");
}

void Funcs::pthreadCondDestroy(pthread_cond_t& cond)
{
  if (pthread_cond_destroy(&cond) != 0)
    throw runtime_error("pthread_cond_destroy()() failed");
}

void Funcs::pthreadCondSignal(pthread_cond_t& cond)
{
  if (pthread_cond_signal(&cond) != 0)
    throw runtime_error("pthread_cond_signal()() failed");
}

void Funcs::pthreadCondBroadcast(pthread_cond_t& cond)
{
  if (pthread_cond_broadcast(&cond) != 0)
    throw runtime_error("pthread_cond_broadcast()() failed");
}

void Funcs::pthreadCondWait(pthread_cond_t& cond, pthread_mutex_t& lock)
{
  if (pthread_cond_wait(&cond, &lock) != 0)
    throw runtime_error("pthread_cond_wait()() failed");
}

//Mutex

void Funcs::pthreadMutexAttrInit(pthread_mutexattr_t& attr)
{
  if (pthread_mutexattr_init(&attr) != 0)
    throw runtime_error("pthread_mutexattr_init() failed");
}

void Funcs::pthreadMutexInit(pthread_mutex_t& lock, pthread_mutexattr_t& attr)
{
  if (pthread_mutex_init(&lock, &attr) != 0)
    throw runtime_error("pthread_mutex_init()() failed");
}

void Funcs::pthreadMutexDestroy(pthread_mutex_t& lock)
{
    if (pthread_mutex_destroy(&lock) != 0)
    throw runtime_error("pthread_mutex_destroy()() failed");
}

void Funcs::pthreadMutexLock(pthread_mutex_t& lock)
{
    if (pthread_mutex_lock(&lock) != 0)
    throw runtime_error("pthread_mutex_lock()() failed");
}

void Funcs::pthreadMutexUnlock(pthread_mutex_t& lock)
{
    if (pthread_mutex_unlock(&lock) != 0)
    throw runtime_error("pthread_mutex_unlock()() failed");
}






